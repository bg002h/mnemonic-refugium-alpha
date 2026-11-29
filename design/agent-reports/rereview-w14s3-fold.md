# Re-review: W-14 s3 whole-diff fold (571d5615 vs 35b70cab), Sonnet reviewer, medium

Fold author: Sonnet implementer, medium. Findings from this fold: 0 C / 0 I / 0 M / 0 N.

Q1 Fix is exactly the s1 text (`&& named_by(r)` at rootrun.rs:560, one-line diff, nothing else in mr-codec). A seat whose key's root names its letter: find still returns that root (made && named), unchanged. Letter named by two plates: first made-and-named root wins, same as before, since the owner of a key had to name the letter anyway; with no made owner the lowest naming root, unchanged. Only changed case: key's root does not name the letter, which now falls to the lowest naming root (the I-1 fix).
Q2 Test runs and passes (nextest, 1 passed). Fixture masks: ROOT1 B,D; ROOT4 E (w14s3_cli.rs:112-115), so root 4 does not name B. Expected text is mr_codec::error::t20c(0,'B',1,path,1,'D',fp(root1),signet,base,None). Spec (SPEC_refugium_mr1.md ~27767): the fact line is only "where a seat's key is another child of root <n>"; seat @0's key is root 4's child, not root 1's, so no fact line is correct and matches the s1 one-root control text ("... matched with this root ..." then tail). Exact-string `holds` on the full message.
Q3 FOLLOWUPS `w14s3-wd-minors` carries s1 M-1..M-4 and s2 M1, M2 verbatim (checked against both reports); status deferred-minor.

Nit-level observation (not counted): the test's leading comment sentence "Root 4 did not name B in the sense that matters here" is muddled; the plain fact is that root 4's plate masks only E. Not worth a fold.

0C/0I/0M/0N
