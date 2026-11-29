#!/usr/bin/env python3
"""Tests for scripts/plan-edits.py: `python3 scripts/test_plan_edits.py`.

Python 3 standard library only, like the script.
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SCRIPT = HERE / "plan-edits.py"

PLAN = """\
# A plan

#### Edit B1: `notes.md` (replace)

````markdown
status: owed
````

````markdown
status: resolved <GREEN>
````
"""

NOTES = "status: owed\n"


def run(root: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(SCRIPT), str(root / "plan.md"), "--step", "B", "--root", str(root), *args],
        capture_output=True,
        text=True,
    )


class Subst(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "plan.md").write_text(PLAN)
        (self.root / "notes.md").write_text(NOTES)

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_value_fills_its_placeholder(self):
        r = run(self.root, "--subst", "GREEN=0123abcd")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual((self.root / "notes.md").read_text(), "status: resolved 0123abcd\n")

    def test_an_empty_value_is_refused_and_nothing_is_written(self):
        # r1 I-3: `--subst GREEN=` (an unset shell variable) used to apply,
        # leaving "resolved " with no hash and exit 0.
        r = run(self.root, "--subst", "GREEN=")
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertEqual(r.stderr, "plan-edits: --subst 'GREEN=': VALUE is empty\n")
        self.assertEqual((self.root / "notes.md").read_text(), NOTES)

    def test_an_empty_value_is_refused_with_check_too(self):
        r = run(self.root, "--subst", "GREEN=", "--check")
        self.assertEqual(r.returncode, 2, r.stdout + r.stderr)
        self.assertEqual(r.stderr, "plan-edits: --subst 'GREEN=': VALUE is empty\n")


if __name__ == "__main__":
    unittest.main()
