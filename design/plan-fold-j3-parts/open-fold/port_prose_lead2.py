#!/usr/bin/env python3
"""J3-PLAN-OPEN answers' fold: §1's flags, the head's status, step 11's B
edits (Q2, Q3, Q7, Q9 lines), step 13's Z2 (Q7's manual line), fill.py."""
import pathlib
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")


def rep(name, old, new, cnt=1):
    p = P / name
    s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:100]!r}")
    p.write_text(s.replace(old, new))


rep("lead-s1.md", """- **Flag changes:** the new verb `mr lost-or-stolen` and its flags
  (`--card`, `--destroyed`, `--held`, `--root-letters`, `--height`,
  `--time`);""", """- **Flag changes:** the new verb `mr lost-or-stolen` and its flags
  (`--card`, `--destroyed`, `--held`, `--root-letters`, `--sibling`
  (J3-PLAN-OPEN Q7), `--height`, `--time`);""")
rep("lead-head.md", """`J3-PLAN-OPEN` question (§3.2) is answered and the answers' plan fold
has merged.""", """`J3-PLAN-OPEN` question (§3.2) is answered and the answers' plan fold
has merged (the answers are folded: §3.2, 2026-10-18).""")
# step 11
rep("lead-stepB.md", """to 1 file(s)` (FOLLOWUPS `mr-fold-j3-build`: each line but (11) gets its
closing GREEN commit, §2, and the entry's status line; (11) is closed by
step 13's edit Z1)""", """to 1 file(s)` (FOLLOWUPS `mr-fold-j3-build`: each line but (11) and
the J3-PLAN-OPEN Q7 manual line gets its closing GREEN commit, §2, and
the entry's status line; those two are closed by step 13's edits Z1 and
Z2)""")
rep("lead-B-edits.md", """- **Status:** `resolved <GP>` (every line but (11), which the toolkit PR closes; RED <RED>)
````
""", """- **Status:** `resolved <GP>` (every line but (11) and the J3-PLAN-OPEN Q7 manual line, which the toolkit PR closes; RED <RED>)
````

#### Edit B16: `design/FOLLOWUPS.md` (replace)

````text
row `fj3_refuse_seat_out_of_range` (its `mk1@7` legs): `owed-to-build`.
````

````text
row `fj3_refuse_seat_out_of_range` (its `mk1@7` legs): `resolved <GV>` (RED <RED>).
````

#### Edit B17: `design/FOLLOWUPS.md` (replace)

````text
row `fj3_member_renumbered_member_lines` (leg 1, "pkh(@1)"): `owed-to-build`.
````

````text
row `fj3_member_renumbered_member_lines` (leg 1, "pkh(@1)"): `resolved <GM>` (RED <RED>).
````

#### Edit B18: `design/FOLLOWUPS.md` (replace)

````text
`fj3_at47_sibling_hint`, and each AT47 row whose block pins line 2a: `owed-to-build`.
````

````text
`fj3_at47_sibling_hint`, and each AT47 row whose block pins line 2a: `resolved <GS>` (RED <RED>).
````

#### Edit B19: `design/FOLLOWUPS.md` (replace)

````text
row `fj3_destination_rule_lines` (header, (a) and (b) legs): `owed-to-build`.
````

````text
row `fj3_destination_rule_lines` (header, (a) and (b) legs): `resolved <GK>` (RED <RED>).
````
""")
# step 13
rep("lead-stepZ.md", """Then FOLLOWUPS (11) (closed by the toolkit PR's number) and the status
file:""", """Then FOLLOWUPS (11) and the J3-PLAN-OPEN Q7 manual line (each closed by
the toolkit PR's number) and the status file:""")
rep("lead-stepZ.md", """Expected: the toolkit PR's number; `plan-edits: applied 1 edit(s) of
step Z to 1 file(s)`; the commit and `pushed`. `target/gate/z-msg.txt`:

```text
fold J slice J3: FOLLOWUPS (11) closed by toolkit PR <TPR>
```""", """Expected: the toolkit PR's number; `plan-edits: applied 2 edit(s) of
step Z to 1 file(s)`; the commit and `pushed`. `target/gate/z-msg.txt`:

```text
fold J slice J3: FOLLOWUPS (11) and the Q7 manual line closed by toolkit PR <TPR>
```""")
s = (P / "lead-stepZ.md").read_text()
s = s.rstrip("\n") + """

#### Edit Z2: `design/FOLLOWUPS.md` (replace)

````text
AT47's letters and line 2a: `owed-to-build`.
````

````text
AT47's letters and line 2a: `resolved` (bg002h/mnemonic-toolkit PR <TPR>).
````
"""
(P / "lead-stepZ.md").write_text(s)
# the step-13 PR body: the toolkit PR names `--sibling`
rep("lead-stepZ.md", """line "Lockstep with bg002h/mnemonic-refugium branch build/fold-j3 (its
draft PR follows); draft until that PR merges.", then the attribution""", """line "Lockstep with bg002h/mnemonic-refugium branch build/fold-j3 (its
draft PR follows); draft until that PR merges. It documents the new
flag `mr lost-or-stolen --sibling <mr1>` (J3-PLAN-OPEN Q7).", then the attribution""")
# fill.py
rep("fill.py", """| **Un-ignore** | `fh_1_help_prints_the_procedure_word_for_word` and `fi_help_prints_the_thirteen_procedures_word_for_word` | P | P |\"\"\"""", """| **Un-ignore** | `fh_1_help_prints_the_procedure_word_for_word` and `fi_help_prints_the_thirteen_procedures_word_for_word` | P | P |
| **J3-PLAN-OPEN Q2** | step 7 refuses an `mk1@<i>` naming no card seat | V | V |
| **J3-PLAN-OPEN Q3** | `member`'s `script:` line in card seats | M | M |
| **J3-PLAN-OPEN Q7** | `--sibling` on the verb, AT47's letters fresh of it, AT47's line 2a | V, S | S |
| **J3-PLAN-OPEN Q7, the manual** | the toolkit manual's `--sibling` | T (step 12) | (toolkit PR) |
| **J3-PLAN-OPEN Q9** | the destination rule's header, (a) and (b) | K | K |\"\"\"""")
rep("fill.py", '"NFN": "183",', '"NFN": "187",')
rep("fill.py", '"BSUBST": "--subst GM=$G_M --subst GG=$G_G --subst GH=$G_H --subst GK=$G_K --subst GP=$G_P",',
    '"BSUBST": "--subst GM=$G_M --subst GV=$G_V --subst GG=$G_G --subst GS=$G_S --subst GH=$G_H --subst GK=$G_K --subst GP=$G_P",')
rep("fill.py", '"NB": "15",', '"NB": "19",')
print("lead2: ok")
