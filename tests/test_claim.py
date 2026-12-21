"""Exercise the claim CLI against disposable Git repositories, including concurrent cloud sessions."""

import os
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
        self.cli("a", "take", "First card", "-")
        listing = self.cli("b", "list")
        self.assertIn("save.rs, gap 24", listing)
        self.assertIn("cloud VM", listing)
        self.assertIn("started", listing)
        self.assertIn("claimed already", self.cli("b", "take", "First card", "-", ok=False))
        self.cli("b", "take", "Second card", "-")

    def test_direction_check(self):
        take = ("take", "--name", "direction-check", "-")
        self.cli("a", *take)
        self.cli("b", *take, ok=False)
        self.assertNotIn("finished, the claim not released", self.cli("b", "list"))
        self.cli("b", "take", "First card", "-")
        self.cli("a", "release", "direction-check")
        self.cli("b", *take)
        listing = self.cli("b", "list")
        self.assertLess(listing.index("First card"), listing.index("direction-check"))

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
