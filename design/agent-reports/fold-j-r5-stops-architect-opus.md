<!-- Persisted by the controller verbatim from the agent's inline return: the
agent ran as a read-only Plan agent and could not write files. -->

**Picks:**
1. Cell 12d / M-5: **(a) keep M-5 deferred**, plus a warning on the FU bullet. M-5's fix text is wrong as written: it would print a command that `create` refuses (T11m). Not blocking.
2. AT80 free-letter list vs this run's `--seeds` letters: **(a) file as a deferred minor for J1.** Not blocking: picking that letter gives either a refusal or a valid card the thief cannot derive.
3. Status paragraph: **(b) add the r5 sentence**, as the fold's own bookkeeping (r1 to r4 each added one). Not blocking, and the paragraph can also be left as it is.

---

# Fold J r5 stop questions: architect answer (Opus 5.5, high)

Repo `/scratch/code/shibboleth/mr-fold-j`, branch `spec/fold-j`, head `4b273a9f`. Inputs read: `design/agent-reports/fold-j-design-r5-fold.md` (stop questions, re-walk), `design/agent-reports/fold-j-design-r5.md` (M-5, N-1), the FOLLOWUPS entry `mr-fold-j-design-r5-deferred-minors` (FOLLOWUPS.md:2863-2881), DESIGN_fold_J.md AT15, AT16, AT47, AT80, §2.1 and §3.2-§3.3, and the SPEC root-mode mask checks.

## Q1. Cell 12d / M-5 (seatless root-made hot parent, `root` lost, `--root -`)

**Pick: (a) keep M-5 deferred.** Also put a warning on the FU's M-5 bullet: its fix text must not be folded verbatim.

**Why.** The spec does not allow a seatless root-made hot parent.
- **T11m.** It refuses any root mask letter that no non-hot seat of the card takes (SPEC:21817-21822, "a root makes exactly the letters its first card uses"). The code does the same at `crates/mr-cli/src/create/rootrun.rs:268-292`: the seat letters checked there leave out the hot seat, and any unused mask letter is refused.
- **The root is never a hot parent.** SPEC:14322-14324 adds "The root is never a hot parent (T5, and `--hot-child` names a seat's seed)".

Two consequences follow:
1. **No first card can have a seatless root-made parent.** A root runs only at the first card (R-Q9, §3.3), and a root letter there must take a non-hot seat. I found no later path that moves a root-made parent off its seat while keeping it as the hot parent: §2.1 and AT83 tie `--hot-child` to seat @<p>'s letter. So cell 12d is reached only when the user lists a non-root letter in `--root-letters` by mistake.
2. **A `--root -` successor cannot make a seatless P' either.** T11m runs on the new root's mask the same way. So with `--root -`, a seatless new parent must be an ordinary seed in `--seeds`. That is what the folded I-2 text already says: "in both, seed <P'> is in `--seeds` and listed by the creator's role".

**M-5's fix text is the wrong direction.** It says: with `--root -`, use "that makes the new parent" in place of "that fills seat @<p>", with no seed <P'> in `--seeds`. That tells the user to put P' in the new root's mask and give no seed. `create` then refuses with T11m ("root <n>'s mask lists <P'>, which no seat of this card takes"). Folding M-5 now would add a printed command that cannot run.

**Is leaving it worse than saying nothing? No, it is not blocking.**
- Read literally, the seatless command is runnable: it asks for an ordinary seed P' in `--seeds`.
- If the user reads the root parenthetical's "seat @<p>" and puts P' in the new mask, or gives no seed, `create` refuses. The refusal is T11m, or the `--seeds`-in-mask refusal (SPEC:21825-21829), or the missing-parent refusal.
- Each of those refusals is safe and names the letter. No wrong card, no wrong seat binding, and no key left to the thief: P' is a new seed either way.

**Recommended text (FOLLOWUPS only; the design note is unchanged).** In `design/FOLLOWUPS.md`, entry `mr-fold-j-design-r5-deferred-minors`, replace the M-5 bullet (line 2873) with:

```
  - M-5 (pre-existing r3): a seatless root-made parent with `--root -` (cell 12d): AT47's root parenthetical names "seat @<p>" and the seatless command says "seed <P'> in `--seeds`", though `create` derives it. Fix: the report's substitution text. **Do not fold that text verbatim** (stop-question review 2026-10-13): T11m (SPEC:21817-21822; `crates/mr-cli/src/create/rootrun.rs:268-292`) refuses a root mask letter no non-hot seat takes, so no root makes a seatless parent, at the first card or at a `--root -` successor. The seatless command's "seed <P'> in `--seeds`" is already right. The J1 spec should instead say the root parenthetical applies only when the parent fills a seat, and that a seatless <P'> is an ordinary seed at a letter outside the new root's mask. Cell 12d itself is reachable only through a mistyped `--root-letters`.
```

## Q2. AT80's free-letter list vs the letters this run's `--seeds` gives (12b + 12c)

**Pick: (a) file it as a deferred minor for J1.** I am not recommending (b) or (c) now.

**Literal walk.** AT80's seatless form ends with AT16's list form. In `create`, the list holds the free letters, which are the letters no card given to the run names (§3.2, "Fresh", design 860-861). So letter L, which this run gives seat @0's new seed in `--seeds`, is on the list. If the user picks L, one of two things happens:

1. **She makes a second seed at L and gives both.** `create` refuses: "`create` refuses two given seeds of one letter" (SPEC:9933), and "`--hot-child` on a letter two given seeds share is refused" (SPEC:311, M5). This is a safe refusal.
2. **She reuses seat @0's new seed L as the parent** (`--hot-child L:24 --first-hot-child L`).
   - L is fresh, so AT15's seatless form does not fire, and §2.1's rule ("<P> or a fresh letter") accepts it.
   - The result is a valid card whose hot parent fills seat @0. SPEC:17645-17649 allows that ("It may fill a cold seat of this card").
   - L is a new seed loaded on a clean signer, so the thief derives nothing.
   - On this successor, every later text takes the seat-parent path, which is consistent.
   - The only loss is that she no longer has a dedicated hot parent. That is a choice of arrangement, not a wrong card.

**Is leaving it worse than saying nothing? No.** There is no wrong card, no wrong seat binding, no unrunnable printed command (AT80 is a refusal with a template), and no key left to the thief.

**Recommended filing text.** Add one bullet to `mr-fold-j-design-r5-deferred-minors`, after the N-5 bullet (line 2878), or file it as its own entry if the owner prefers:

```
  - S-2 (r5 fold stop question 2, 2026-10-13): in `create`, AT16's list form (AT80's seatless form, AT15) lists as free a letter this run gives a replaced seat's new seed in `--seeds` or `--word1`, since no card given to the run names it. Picking it gives either the two-given-seeds refusal (SPEC:9933, M5) or a hot parent that fills that seat (valid, safe). Fix candidate for J1: one §3.2 sentence: "In `create`, AT16's list form leaves out every letter this run's `--seeds` or `--word1` gives a seat."
```

**Note for the J1 author, not a blocker.** Any later fix should also leave out `--word1` letters, not only `--seeds` letters. With `--word1 @0=WORD1`, seat @0's seed is not a given seed, so SPEC:9933's two-given-seeds rule cannot catch a second seed at L. The parent letter check compares seats only (`crates/mr-codec/src/hot.rs:403-417`). I have not checked whether another `create` check refuses a seatless parent that shares a letter with a key-only seat. That is outside this question's cells.

## Q3. Status paragraph (no r5 sentence)

**Pick: (b), as the fold's own bookkeeping.** The r1, r2, r3 and r4 folds each added a Status sentence. This is not a deferred r5 minor: N-1 is about the r4 sentence's accounting and stays deferred. Adding the r5 sentence does not fold N-1.

**Is leaving it worse than saying nothing? No.** No printed text, card, seat or command depends on it. Without the sentence, the paragraph just reads as if r4 were the last fold. Option (a) is acceptable if the owner wants to batch it.

**Exact text.** In `design/DESIGN_fold_J.md`, the Status paragraph, after "changed is marked there likewise." (line 31), insert:

```
 **Pre-spec review r5** (`design/agent-reports/fold-j-design-r5.md`,
0C/3I/5M/5N) is folded (owner 2026-10-13: I-1, I-2 and I-3 with the
reviewer's fix texts; M-1 to M-5 and N-1 to N-5 filed as FU
`mr-fold-j-design-r5-deferred-minors`). Every §7.2 row the r5 fold
changed is marked there likewise.
```

This is option (b)'s text plus the closing sentence the r2, r3 and r4 sentences use. That sentence is true: AT15, AT47 and AT80 carry "Changed by fold r5 (2026-10-13): re-approve."

### Critical files
- /scratch/code/shibboleth/mr-fold-j/design/DESIGN_fold_J.md (lines 3-31 Status; 1596 AT15; 1597 AT16; 1628 AT47; 1661 AT80; 260-276 §2.1; 860-873 §3.2; 916-930 §3.3)
- /scratch/code/shibboleth/mr-fold-j/design/FOLLOWUPS.md (2863-2881)
- /scratch/code/shibboleth/mr-fold-j/design/SPEC_refugium_mr1.md (21817-21829 T11m and `--seeds`-in-mask; 14322-14324; 9933; 311; 17645-17652)
- /scratch/code/shibboleth/mr-fold-j/crates/mr-cli/src/create/rootrun.rs (268-292, T11m)
- /scratch/code/shibboleth/mr-fold-j/crates/mr-codec/src/hot.rs (403-417, parent letter check)
