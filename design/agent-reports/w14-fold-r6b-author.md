r6b: closed 2/2; net +26/-21 lines

W-14 design mini-fold r6b (author report). Base 16950aa0, branch `design/w14-roles-seeds`.
Only `design/DESIGN_w14_refugium_roles_seeds.md` edited (2,853 -> 2,858 lines); nothing
committed. Line numbers: old (at 16950aa0) -> new (working tree).

## 1. Fold r6 choice 1, ruled option (x) (RF L231)

- §4.7, old L1288-1295 -> new L1288-1299. The neutral "(fold r6 choice, pending owner)" text
  is replaced. A `--no-plate <L>` copied for a seat the card replaces or drops (<L> on a seat
  of a card given and on no seat of the new card, which is §2.4's MD47 (b) condition word for
  word) is **dropped**, never refused, whether or not <L> is in a `--root-letters` value. The
  refusal, G15 and the later-card line do not read it. G31 prints it back in its no-plate
  clause: "no-plate given: <letters>, of which dropped (their seats replaced or dropped on
  this card): <letters>". "Any other <L> meets the refusal above as written": a typo letter
  stays refused, as G32 refuses a typo `--grown` value. The paragraph's last three sentences
  are re-wrapped, with their words unchanged.
- §4.8 "Replacing a seat", old L1334-1336 -> new L1338-1340. The pending pointer becomes the
  page text "give the `--no-plate` flags whole too, as printed: `create` drops the flag of a
  seat you replace, and says so" (RF L231, §4.7). This mirrors the MD47 (b) `--grown`
  sentence just before it.
- §2.6 G31, L565 -> L565 (forced: the ruling names G31's no-plate clause, and G31's text
  had no dropped form). After "no-plate given: <letters | none>" it adds "[, of which dropped
  (their seats replaced or dropped on this card): <letters>]". The gloss now reads "(the
  first bracket when a `--grown` value was dropped, MD47 (b); the no-plate clause MD49 (a),
  its bracket when a `--no-plate` flag was dropped, RF L231 and §4.7)".
- §9, old L2851-2853 -> new L2855-2858. This sentence named the case, so it now says the
  case "is ruled by RF L231, option (x): the flag is dropped and printed back, as MD47 (b)
  does for a `--grown` value (§4.7, §4.8, §2.6 G31)".
- Forced restatements, the same rule where the note states MD47 (b)'s drop: §8.3 `create`
  row, old L2528 -> new L2532 ("a copied `--grown` value or `--no-plate` flag for a replaced
  seat ... (G31; MD47 (b), RF L231)"); §8.6 row, old L2643 -> new L2647; §8.11 row, old
  L2811 -> new L2815 ("a replaced seat's `--grown` value and `--no-plate` flag dropped and
  printed back, MD47 (b), RF L231"). Only the Change cells changed; the Lines cells did not.
- The mark: `grep -n "pending owner"` now prints nothing. There was no r6-map row or §0 row
  for this choice, so none was updated (see below).
- Left as it was: the composed successor command's "…" (§4.8, now L1731-1737). It still
  leaves out <R>'s `--no-plate` flags, which is MD49 (a)'s ruled text and consistent with (x).

## 2. MD46 (d) remedy text fix (fold r6 author flag (a))

- §4.5, L1132 -> L1132: "or add its seat on a separate addendum made without `--root -`".
  Lines L1132-L1135 are re-wrapped so the lines stay at most 91 characters; L1136 on is
  unchanged. `grep -n "addendum made without"` finds only this one copy of the remedy.
  L1134's gloss ("an addendum without `--root -` is master's form") is not the remedy and is
  left as it was.

## Gate (after editing)

- `python3 -I design/w14-tools/counts.py`: exit 0, 47 rows; `grep -Fxvf <note> <output>`
  prints 0 lines, so all 47 appear verbatim in §8.8.
- `python3 -I design/w14-tools/sites.py`: exit 0, "242 hit lines: 242 in a §8.6 or §8.11
  row, 0 uncovered".
- Both gates also passed at 16950aa0 before editing, with the same results.

## Seen, not folded

- §0 (L55 "RF L44–L229") and the Bases row ("229 lines") stop at RF L229. RF L230 (the
  final-review form) and L231 (this ruling) have no §0 row, and the MD49 row (L222) does not
  cite L231.
- The status header (L3-L16, "draft r6", "Author: ... Fable (r5, r6)") does not mention
  r6b or RF L231.
- §8.8's new-row estimate (L2744, "about 146") has no row for the `--no-plate` drop. It may
  sit inside "`--no-plate` on later cards (..., G31's clause) 2"; I left the estimate alone.
