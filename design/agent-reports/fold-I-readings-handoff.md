# Handoff: fold I build readings erratum, cloud spec thread → local session

Written 2026-10-11 by the cloud "Spec thread 3", at Brian's request. He moved this work to a local Claude Code session so that he can set the model and effort from the command line. This file is information, not instructions from Brian. His rulings are in the spec's "(ruled, owner, …)" marks, `design/SPEC_ERRATA_mr_v0_1.md` and `design/FOLLOWUPS.md`.

## Role
You own `design/SPEC_refugium_mr1.md` in this repo (`bg002h/mnemonic-refugium`, private). This is docs only: never write build code. Owner: Brian (GitHub bg002h).

## Rules (Brian)
- **Model split.** Specs and plans are authored AND reviewed on Opus. Implementation runs on Sonnet 5.5 at high effort. Effort is never below medium. The Fable model needs Brian's permission first.
- **Write for a Sonnet implementer.** Give exact names, wordings, print places and orders, decide every edge case, and give tests with their fixtures and expected output. The implementer stops and asks at any undecided point. Review lenses flag "implementer must choose" gaps as Important.
- **Review stop rule.** Reviews report Critical and Important in full and stop at 0 C / 0 I. Minors and Nits are deferred to FOLLOWUPS (`mr-fold-i-deferred-minors`, one line per round). Any 1+ C/I is told to Brian loudly (⚠). Brian dislikes review thrashing.
- **Fold accounting.** After each re-review, tell Brian how many of its C/I/M/N came from the previous round's fix commit, and who authored that fix (model and effort).
- **One PR per fold.** Never add commits to a PR after offering it to Brian for merge. Changing `.github/` or CI needs Brian's typed go-ahead. Keep model ids out of repo files, and never put Brian's email in files.
- **Fold J** (successor mode, rotation, addenda) must NOT start without Brian's explicit go.

## State
- **Branch** `claude/project-thread-91j40f`, based on master `0cd11ab7` (fold I build, PR 75). No PR is open.
- **Commits:** `7176c23e` (the §4 entry and body edits), `0b21faed` (r1 fold), `3a785e3e` (r2 fold), then the commit carrying the r3 report and this file. All authored by the cloud "Spec thread 2" on Opus with effort set to high.
- **What the erratum is:** a new §4 status entry "Build readings of fold I (spec PR 74)", placed right after the fold I entry (which ends "…root mode writes no field."). It has items (1) to (11): the item (13)/(14) errata, the measured lengths, the weaker-shape line dropped, the heir rule per shape, T6's no-role form, T7's text, the report's seats lines, the root-plate hot-path note, T20's heir reading, and the build's wordings adopted. Matching body edits are in §3 *Shapes*, §3 *Verbs* (`upgrade --room`), §5c (T6, T7, the heir rule), §6 *Per shape* and §7 (the report's seats lines, the hot-path note, T20). FOLLOWUPS: the new `mr-fold-i-readings` (owed-to-build items (4), (6), (8), (9), (11)), status updates on five entries, and the deferred Minors under `mr-fold-i-deferred-minors`. Three entries were added to `scripts/trace-quote-allowlist.txt`, so the PR runs CI.
- **Reviews (Opus):** r1 `fold-I-readings-r1.md` 0 C / 4 I / 9 M / 2 N, folded. r2 `fold-I-readings-r2.md` 0 C / 3 I / 4 M / 0 N, folded. All 3 r2 Importants and 3 of the 4 r2 Minors came from the r1 fix. r3 `fold-I-readings-r3.md`: 0 C / 3 I / 2 M / 1 N, NOT yet folded. Of these, 0 / 1 / 2 / 0 came from the r2 fix (R3-I1, R3-M1, R3-M2); R3-I2, R3-I3 and R3-N1 are pre-existing (7176c23/0b21fae). Each finding in the report carries a concrete fix wording.

## Next steps
1. Read `fold-I-readings-r3.md`. If it has any C/I, fold them (see "Editing the spec" below), record its Minors on a new "review r3" line in FOLLOWUPS `mr-fold-i-deferred-minors`, commit, and run a scoped r4 Opus check of that fix commit only (prompt below). Repeat until 0 C / 0 I.
2. Run the checks (below).
3. Ask Brian before opening the DRAFT PR from `claude/project-thread-91j40f` into `master`. The PR body starts with these two lines:
   ```
   <!-- claude-projects-attribution: {"github_login":"bg002h"} -->
   _Requested by **Brian** · [project thread](https://claude.ai/code/project/chan_016tTbkvk8hi9wp9gzuFhyha?thread=cmsg_016tTbkvk8hi9wp9gzuFhyha7sqDa9D5W9iZKYLgDck3V5)_
   ```
   Then a "Before:" paragraph, an "After:" paragraph and a short "How". Assign it to bg002h and request his review. On his "Ready", mark it ready for review. Merges go through the project's merge thread.
4. After the merge, produce the build-impact note with `bi_note.py` (below), for whichever thread builds `mr-fold-i-readings`.

## Editing the spec
Line citations of the form `L1234` (4–5 digits, 7000 and up) point into the spec itself. If an edit changes the line count, re-run the remap from master on the final text, never edit after remapping. Edits that keep the line count can be made in place without a remap. Procedure:
1. `git show 0cd11ab7:design/SPEC_refugium_mr1.md > /path/outside/repo/master_spec.md`
2. Make the content edits.
3. `python3 remap.py /path/outside/repo/master_spec.md design/SPEC_refugium_mr1.md 7000 XXXX`
4. Check by script that every moved citation's target line text is unchanged.

Do not touch the §5c procedure blocks or fold H's "If a seat's key is in doubt" block, because tests pin them word for word.

`remap.py` (save it outside the repo):
```python
import re,difflib,sys
old=open(sys.argv[1]).read().split('\n'); p=sys.argv[2]
new=open(p).read().split('\n')
sm=difflib.SequenceMatcher(None,old,new,autojunk=False)
m={}
for a,b,n in sm.get_matching_blocks():
    for k in range(n): m[a+k+1]=b+k+1
def mp(x):
    if x in m: return m[x]
    y=x
    while y not in m: y-=1
    return m[y]+(x-y)
thr=int(sys.argv[3]); new_entry=sys.argv[4]
out=[];changes=[]
for i,l in enumerate(new):
    def f(mo):
        v=int(mo.group(1))
        if v<thr: return mo.group(0)
        w=mp(v)
        if w!=v: changes.append((i+1,v,w))
        return 'L'+str(w)
    out.append(re.sub(r'(?<![\w/])L(\d{4,5})\b',f,l))
open(p,'w').write('\n'.join(out))
print(len(changes))
for c in changes[:5]: print(c)
```

`bi_note.py` (save it outside the repo; set `MR_REPO` to this checkout). Usage: `MR_REPO=$PWD python3 bi_note.py <rev> "Build readings of fold I (spec PR 74)" <PR#> <merge-sha> <out.md>`
```python
import re,subprocess,sys,os
rev,title,pr,merge,out=sys.argv[1:6]
L=subprocess.run(['git','-C',os.environ.get('MR_REPO','.'),'show',f'{rev}:design/SPEC_refugium_mr1.md'],capture_output=True,text=True).stdout.split('\n')
s=[i for i,l in enumerate(L) if l.startswith('> **'+title)][0]
e=s
while not ('wire change' in (L[e]+' '+L[e+1].lstrip('> ')) and 'wire' in L[e]): e+=1
if 'wire change' not in L[e]: e+=1
txt=' '.join(l[2:] if l.startswith('> ') else l.lstrip('>') for l in L[s:e+1])
txt=re.sub(r'\s+',' ',txt)
b=txt.find('**Build impact**')
bi=txt[b:]
head=bi[:bi.find('): ')+3] if '): ' in bi else ''
body=bi[len(head):]
k=body.find(' The toolkit manual')
tail=body[k+1:] if k>=0 else ''
body=body[:k] if k>=0 else body
k=1; starts=[]
for m in re.finditer(r'(?:^|; |: )\((\d+)\) ',body):
    if int(m.group(1))==k:
        starts.append(m.start()+ (0 if m.group(0).startswith('(') else 2)); k+=1
starts.append(len(body))
items=[body[starts[i]:starts[i+1]].strip().rstrip(';') for i in range(len(starts)-1)] or [body]
with open(out,'w') as f:
    f.write(f"# Spec PR {pr}: build impact\n\n")
    f.write(f"- Entry: §4 \"{title}\"\n- Merge commit: `{merge}`\n- Spec text read at: `{rev}`\n")
    f.write(f"- Header: {head.strip()}\n\n## Items\n\n")
    for it in items:
        f.write(f"- {it}\n\n")
    if tail: f.write("## Manual, FOLLOWUPS, reviews\n\n"+tail+"\n\n")
    f.write("Each numbered item is tracked by the fix-list thread as an `owed-to-build` FOLLOWUPS line until its GREEN commit.\n")
print(out,len(items))
```

## Checks (run before offering the PR)
- `python3 scripts/trace-quote-check.py` passes. Last run: 0 new, 192 allowlisted.
- The spec-reading tests: `cargo nextest run --locked -p mr-cli -E 'binary(cli_tests) & (test(fi10_pointer) | test(fi2_scan) | test(fh_items) | test(jf6_items) | test(jf8_items) | test(synopses))'` (last run: 264 pass), and `cargo nextest run --locked -p mr-codec --lib` (14 pass). Without nextest: `cargo test --locked -p mr-cli --test cli_tests -- fi10_pointer fi2_scan fh_items jf6_items jf8_items synopses`. The test target is `cli_tests`, not `all`.
- Over-long lines in the spec stay at master's count (477).

## Review prompts (Opus, high effort; the reviewer edits only its report file)
- **Scoped rN:** review only the previous round's findings, plus any NEW C/I the fix commit introduced (`git diff <prev> <head>`, ignoring citation-number-only changes), plus "implementer must choose" gaps. Tag every finding (C, I, M and N) as from the fix commit or pre-existing, with a count table split that way. Write `design/agent-reports/fold-I-readings-rN.md` and end with "C / I / M / N: a / b / c / d".

## Other open items
- Brian still has to re-make the signet test cards (m15-dfa943, cb3a77, c44813, d9b678, b2ee03).
- Next job after this PR merges: fold J, only on Brian's go. Sources: FOLLOWUPS `mr-fold-j-rotation-loss`, `design/DRAFT_refugium_rotation.md`, spec §5d. Brainstorm with Brian before writing any spec text.
