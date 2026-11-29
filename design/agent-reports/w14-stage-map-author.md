stage map: §10 68 lines; FOLLOWUPS +14 lines

# W-14 stage map (parking commit): author report

Brief `coordinator/briefs/w14-stage-map.md`, branch `design/w14-roles-seeds` at 8af2e15b (note
unchanged since 97019092: `git diff --stat 97019092 HEAD` touches only the final review). Not
committed. Diff: note +71 / -0 (the `---` separator, a blank line, then §10 at L2862-2929);
FOLLOWUPS +14 / -0 (the **Stages:** line, and the new entry `w14-final-review-stage1-minors`).

## Gate

- `python3 -I design/w14-tools/counts.py`: exit 0; 47 rows, every one identical to a line of the note's §8.8 (0 differ).
- `python3 -I design/w14-tools/sites.py`: exit 0; "242 hit lines: 242 in a §8.6 or §8.11 row, 0 uncovered".

## Unassigned

- FOLLOWUPS `w14-design-r1-deferred-minors`, "unassigned (decide at stage 2's spec)": journey N1, create-advice M4, M9, M10, trust M3, A6.
- create-advice M5's `--grown`/`--no-plate` part (its stage-2 part is §5 open point (g)).
- The 5a/5b split of stage 5's 15 deferred minors (the review gives them to stage 5 only).

## Readings the coordinator may want to reverse

1. The brief's rule sends items outside §5's inheritance list to "unassigned" unless Part 2 lists them as stage-1 Minors. Three are mapped to **stage 2** instead, because the review places them there: create-advice M3 (Part 2 *Deferred minors*: "is stage 2"), wire W7 (§5 open point (h)) and create-advice M5 (§5 open point (g)). If you want the literal rule, change them to "unassigned".
2. create-advice M2 (`--refugium-of 0` undecided) is mapped to "no stage", because RF L233 (4) cuts `--refugium-of`. Its status is unchanged.
3. The review's row 5 ranges leave out AT29's grandchild form (note L1691-1702), which sits inside stage 3's "L1691-1746". I copied the ranges as given, and 5b's cell points to L1691-1702.
4. The 5b row's pointers, and moving MD29, MD30, MD36 and G19 from 5a to 5b, are my own. I located them at 97019092 from the review's split ("two-level walk, MD36, G19, grandchild forms, S4 twice") and its §4 nesting row (RF L191, L192, L210, L216). The cell says that every depth-2 text is 5b's.
5. The `<n>:none` cut also takes the bare `none` of a one-root set (it is the same no-seat root, MD35 (b), and the `none` warning covers both, note L1527). Final review M4, copied verbatim into the new entry, says stage 1's spec parses `none` and takes it as typed. M4 predates the cut, so stage 1's spec must now decide what `none` does.
6. Stage 2's ranges, as given, contain grandchild texts: §5.5 L1942 and L1965, and §7.7 L2413. The map leaves them where the review put them.
7. §2 item 4 (`--grown none` from stage 1) is written as the review gives it: recommended, with the alternative (G30 reads a missing `--grown` as `none`) left as the owner's call. RF L232 makes Part 1 §2 binding.
8. Open point (e) is marked "(`--pin-epoch` is cut, RF L233 (3).)". The note's top status line ("draft r6, for the final review") is untouched, because no text is folded.
