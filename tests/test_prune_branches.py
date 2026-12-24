"""tools/prune-branches.sh against disposable repositories: what goes, and what must stay."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import unittest

SCRIPT = Path(__file__).resolve().parent.parent / "tools/prune-branches.sh"
OLD = f"@{int(time.time()) - 3 * 86400} +0000"
NEW = f"@{int(time.time()) - 3600} +0000"


class PruneBranchesTest(unittest.TestCase):
    def setUp(self):
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.env = dict(os.environ, GIT_AUTHOR_NAME="Cloud", GIT_COMMITTER_NAME="Cloud",
                        GIT_AUTHOR_EMAIL="test@example.org", GIT_COMMITTER_EMAIL="test@example.org",
                        GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1", GIT_ALLOW_PROTOCOL="file")
        self.repo = root / "advisor"
        self.fixtures = self.repo / "tests/fixtures/private"
        self.remotes = {}
        for folder in (self.repo, self.fixtures):
            folder.mkdir(parents=True, exist_ok=True)
            self.git(folder, "init", "-q", "-b", "main")
            self.commit(folder, "base", OLD)
            self.git(folder, "branch", "claude/merged-old")
            self.git(folder, "branch", "feature-merged-old")
            self.git(folder, "checkout", "-q", "-b", "claude/unmerged-old")
            self.commit(folder, "not landed", OLD)
            self.git(folder, "checkout", "-q", "main")
            self.commit(folder, "today", NEW)
            self.git(folder, "branch", "claude/merged-today")
            remote = root / (folder.name + ".git")
            self.git(folder, "clone", "-q", "--bare", ".", str(remote))
            self.git(folder, "remote", "add", "origin", str(remote))
            self.remotes[folder] = remote
        (self.repo / "tools").mkdir()
        self.script = shutil.copy(SCRIPT, self.repo / "tools")

    def git(self, folder, *args, **env):
        return subprocess.run(["git", *args], cwd=folder, env=dict(self.env, **env), check=True,
                              capture_output=True, text=True).stdout

    def commit(self, folder, message, date):
        self.git(folder, "commit", "-qm", message, "--allow-empty",
                 GIT_AUTHOR_DATE=date, GIT_COMMITTER_DATE=date)

    def prune(self, *args, **env):
        return subprocess.run(["bash", self.script, *args], env=dict(self.env, **env), check=True,
                              capture_output=True, text=True, timeout=30).stdout

    def branches(self, folder):
        return set(self.git(self.remotes[folder], "branch", "--format=%(refname:short)").split())

    def test_only_old_merged_cloud_branches_go(self):
        before = self.branches(self.repo)
        self.assertIn("Would delete 1", self.prune("--dry-run"))
        self.assertEqual(self.branches(self.repo), before)
        out = self.prune()
        self.assertEqual(out.count("Deleted 1"), 2, out)
        for folder in (self.repo, self.fixtures):
            self.assertEqual(self.branches(folder), before - {"claude/merged-old"})
        self.assertEqual(self.prune(), "")

    def test_a_branch_pushed_to_after_the_check_stays(self):
        # A git that lands new work on the branch between the script's fetch and its push
        shim = self.repo.parent / "bin"
        shim.mkdir()
        real = shutil.which("git")
        (shim / "git").write_text(
            f'#!/usr/bin/env bash\nif [ "$3" = push ]; then {real} -C "$2/$({real} -C "$2" rev-parse --show-cdup)" '
            f'push -q origin claude/unmerged-old:claude/merged-old; fi\nexec {real} "$@"\n')
        (shim / "git").chmod(0o755)
        self.assertEqual(self.prune(PATH=f"{shim}:{self.env['PATH']}"), "")
        for folder in (self.repo, self.fixtures):
            tip = self.git(self.remotes[folder], "rev-parse", "claude/merged-old")
            self.assertEqual(tip, self.git(folder, "rev-parse", "claude/unmerged-old"))

    def test_offline_says_nothing(self):
        for remote in self.remotes.values():
            remote.rename(remote.with_suffix(".gone"))
        self.assertEqual(self.prune(), "")


if __name__ == "__main__":
    unittest.main()
