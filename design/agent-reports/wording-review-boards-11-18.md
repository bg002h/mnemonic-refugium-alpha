# WORDING_REVIEW: mr-gui design-board wordings (11-18), report

Model: Claude Sonnet 5.5 (claude-sonnet-5-5)

**⚠ CRITICAL: my first `git push -u origin docs/wording-review-boards-11-18` pushed the wordings commit 14d254fdc straight to origin/master (the new branch tracked origin/master, push.default=upstream, so the branch name was not used). origin/master is now 14d254fdc (parent 5c4f5966b, one doc file changed). I did not force-push or revert. No PR exists: GitHub reports "no commits between master and the branch". The branch docs/wording-review-boards-11-18 was pushed afterwards at the same commit. Owner decision needed: reset master to 5c4f5966b with --force-with-lease, or keep it, then open the draft PR from a new branch.**

Counts: BD-W 95 (script count of `- **BD-W` bullets in the file), BD-WI 5.

Not placed or undecided:
- Hidden board's move button on the main wallet's screen: drawn as the placeholder [Move them into this wallet]; V2-Q3 rules the label only for a variant's own button. Listed as BD-W60 with its brackets; flagged BD-WI3.
- Dashboard/grid, key-legend and other existing lines already in the app were not listed (only lines new on the boards).
- Hedge words (may/might/could): none in screen text; two board notes hold "may" and are not listed.
- Verbatim check: every listed text was matched by script against the stripped board text; the only miss is the ruled V2-Q3 label, which is by design.

Gate: scripts/trace-quote-check.py (0 new, 0 stale), scripts/trace-runs-check.py (0 new, 0 stale) pass; no CI workflow reads WORDING_REVIEW.md apart from a literal check in scripts/plan-fixed-excision-check.py (needs arguments; the appended text does not touch the line it checks). Output: /tmp/claude-1000/gate.txt.

PR number: none (see the critical note).

Counts: Critical 1, Important 0, BD-W 95, BD-WI 5
