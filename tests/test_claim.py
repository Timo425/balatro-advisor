"""Exercise the claim CLI against disposable Git repositories, including concurrent cloud sessions."""

import os
import platform
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from tools import claim


class ClaimTest(unittest.TestCase):
    def setUp(self):
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.env = dict(os.environ, GIT_AUTHOR_NAME="Cloud", GIT_COMMITTER_NAME="Cloud",
                        GIT_AUTHOR_EMAIL="test@example.org", GIT_COMMITTER_EMAIL="test@example.org",
                        GIT_AUTHOR_DATE="2026-12-01T10:00:00Z", GIT_COMMITTER_DATE="2026-12-01T10:00:00Z",
                        GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file")
        self.repo = root / "advisor"
        fixtures = self.repo / "tests/fixtures/private"
        for folder in (self.repo, fixtures):
            folder.mkdir(parents=True)
            self.git(folder, "init", "-q", "-b", "main")
        (self.repo / "docs").mkdir()
        (self.repo / "docs/queue.md").write_text("## First card\n## Second card\n")
        self.git(self.repo, "add", "docs")
        for folder in (self.repo, fixtures):
            self.git(folder, "commit", "-qm", "base", "--allow-empty")
            remote = root / (folder.name + ".git")
            self.git(folder, "clone", "-q", "--bare", ".", str(remote))
            self.git(folder, "remote", "add", "origin", str(remote))
            self.git(folder, "fetch", "-q", "origin")
        (self.repo / "tools").mkdir()
        self.script = self.repo / "tools/claim.py"
        shutil.copyfile(claim.__file__, self.script)
        self.body = "- Changes: save.rs, gap 24\n- Heavy jobs: cloud VM\n- State: started\n"

    def git(self, folder, *args):
        subprocess.run(["git", *args], cwd=folder, env=self.env, check=True)

    def cli(self, worker, *args, ok=True):
        env = dict(self.env, BAV_CLAIMS_DIR=str(self.repo.parent / worker))
        result = subprocess.run([sys.executable, self.script, *args], env=env, input=self.body,
                                capture_output=True, text=True, timeout=15)
        self.assertEqual(result.returncode == 0, ok, result.stdout + result.stderr)
        return result.stdout + result.stderr

    def test_scope_and_collision(self):
        taken = self.cli("a", "take", "First card", "-")
        self.assertIn('rename this chat to "First card"', taken)
        self.assertIn("set_session_title", taken)  # named: a cloud chat told only "the tool that sets it" read the title and went on
        self.body += "- Note: widened\n"
        self.assertNotIn("rename this chat", self.cli("a", "take", "First card", "-", "--replace"))
        listing = self.cli("b", "list")
        self.assertIn("save.rs, gap 24", listing)
        self.assertIn("cloud VM", listing)
        self.assertIn("started", listing)
        self.assertIn("claimed already", self.cli("b", "take", "First card", "-", ok=False))
        self.cli("b", "take", "Second card", "-")

    def test_pause_keeps_claim_without_stale_questions(self):
        for name in ("status.py", "bench_data.py", "pull-fixtures.sh"):
            shutil.copyfile(Path(claim.__file__).with_name(name), self.script.parent / name)
        self.git(self.repo / "tests/fixtures/private", "branch", "-q", "--set-upstream-to=origin/main")
        self.cli("a", "take", "First card", "-")
        self.cli("a", "take", "Second card", "-")
        self.cli("a", "update", "second-card", "checking a paused: example")
        env = dict(self.env, HOME=str(self.repo.parent), CLAUDE_PROJECT_DIR=str(self.repo),
                   CLAUDE_CODE_REMOTE="true")

        def output(*args):
            return subprocess.run(args, cwd=self.repo, env=env, capture_output=True, text=True,
                                  check=True, timeout=15).stdout

        for state in ("step 1 paused: decide next seed", "paused: waiting for input", "resumed"):
            with self.subTest(state=state):
                self.cli("a", "update", "first-card", state)
                listing = self.cli("b", "list")
                hook = output("bash", "tools/pull-fixtures.sh")
                report = output(sys.executable, "-B", "-c", "from tools import status; status.claims()")
                for view in (listing, report):
                    self.assertIn(state, view)
                    self.assertEqual(view.count("STALE"), 2 if state == "resumed" else 1, view)
                    self.assertEqual(view.count("PAUSED"), 0 if state == "resumed" else 1, view)
                self.assertIn("STALE", hook)
                warnings = hook.split("STALE", 1)[1]
                self.assertIn("second-card", warnings)
                self.assertEqual("first-card" in warnings, state == "resumed", hook)
                self.assertIn("claimed already", self.cli("b", "take", "First card", "-", ok=False))

    def test_direction_check(self):
        shutil.copyfile(Path(claim.__file__).with_name("timing.py"), self.script.parent / "timing.py")
        budgets = self.script.parent / "timing-states.txt"
        take = ("take", "--name", "direction-check", "-")
        budgets.write_text("budget quick 40 other-machine\n")
        self.assertIn("main PC", self.cli("b", *take, ok=False))
        self.assertIn("No claims", self.cli("b", "list"))
        local = f"budget quick 40 {platform.node()}\nbudget full 165 {platform.node()}\n"
        budgets.write_text(local)
        self.cli("a", *take)
        self.cli("b", *take, ok=False)
        self.assertNotIn("finished, the claim not released", self.cli("b", "list"))
        budgets.write_text("budget quick 40 other-machine\n")
        self.cli("b", "take", "First card", "-")
        self.cli("b", "release", "direction-check", ok=False)
        self.cli("b", "update", "direction-check", "running", ok=False)
        self.cli("b", "update", "./direction-check.md", "running", ok=False)
        self.cli("b", "release", "./direction-check.md", ok=False)
        budgets.write_text(local)
        self.cli("a", "release", "direction-check")
        self.cli("b", *take)
        listing = self.cli("b", "list")
        self.assertLess(listing.index("First card"), listing.index("direction-check"))

    def test_list_says_when_a_direction_check_is_due(self):
        shutil.copyfile(Path(claim.__file__).with_name("timing.py"), self.script.parent / "timing.py")
        budgets = self.script.parent / "timing-states.txt"
        local = f"budget quick 40 {platform.node()}\nbudget full 165 {platform.node()}\n"
        budgets.write_text(local)

        def finished(n):
            (self.repo / "docs/direction-check.md").write_text(
                "- a step\n" * 6 + "\n## Finished since the last direction check\n\nText.\n\n" + "- A card\n" * n)
            self.git(self.repo, "add", "docs")
            self.git(self.repo, "commit", "-qm", "finished")
            self.git(self.repo, "push", "-q", "origin", "main")

        finished(4)
        self.assertNotIn("DUE", self.cli("a", "list"))
        finished(5)
        self.assertIn("DIRECTION CHECK DUE: 5 cards", self.cli("a", "list").splitlines()[-1])
        budgets.write_text("budget quick 40 other-machine\n")
        self.assertNotIn("DUE", self.cli("a", "list"))
        budgets.write_text(local)
        self.cli("a", "take", "--name", "direction-check", "-")
        self.assertNotIn("DUE", self.cli("b", "list"))

    def test_priority_survives_updates_and_equal_timestamps(self):
        self.cli("a", "take", "Second card", "-")
        self.cli("b", "take", "First card", "-")
        self.cli("a", "update", "second-card", "testing")
        listing = self.cli("b", "list")
        self.assertLess(listing.index("Second card"), listing.index("First card"))
        self.assertIn("testing", listing)

    def test_identical_simultaneous_takes(self):
        # Both sessions sync before either writes. Same identity, text and second yield the same commit.
        for worker in ("a", "b"):
            self.cli(worker, "list")
        for worker in ("a", "b"):
            clone = self.repo.parent / worker
            (clone / "claims").mkdir()
            (clone / "claims/direction-check.md").write_text(self.body)
            result = subprocess.run(
                [sys.executable, "-c", "import claim; print(claim.push('claim: direction-check', retries=0))"],
                cwd=self.script.parent, env=dict(self.env, BAV_CLAIMS_DIR=str(clone)),
                capture_output=True, text=True, timeout=15, check=True)
            self.assertEqual(result.stdout.strip(), str(worker == "a"))
