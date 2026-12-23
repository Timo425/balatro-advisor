"""What an LLM playing a run (tools/agent_play.py) mustn't read is hidden in the places this repo's tools keep it.
Run: python3 -m unittest tests.test_agent_hide"""
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

# In a process of its own: the lists are built at import, from HOME and the folders that exist then
PROBE = """
import json, sys
sys.path.insert(0, "tools")
import agent_play, claim, cli_session, find_saves
s = cli_session.Session("claude", "m", "high", sys.argv[1], hide=agent_play.HIDE)
print(json.dumps({"hide": [str(p) for p in agent_play.HIDE], "box": s._box(),
                  "kept": [str(p) for p in (find_saves.DATA, find_saves.CACHE, find_saves.FIXTURES.resolve(), claim.CLONE)]}))
"""


class AgentHide(unittest.TestCase):
    def probe(self, make=()):
        home = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        for d in make:
            (home / d).mkdir(parents=True)
        env = {k: v for k, v in os.environ.items() if k not in ("CLAUDE_CONFIG_DIR", "BAV_CLAIMS_DIR")}
        r = subprocess.run([sys.executable, "-c", PROBE, str(home / "out")], cwd=REPO, env={**env, "HOME": str(home)},
                           capture_output=True, text=True, check=True)
        return home, json.loads(r.stdout)

    def test_the_run_datas_copies_are_hidden(self):
        mirror = re.search(r'^mirror="\$HOME/([^"]+)"', (REPO / "tools/push-data.sh").read_text(), re.M).group(1)
        home, got = self.probe([".local/share/balatro-advisor", mirror, ".cache/balatro-advisor-claims",
                                ".cache/balatro-advisor-find-saves", "balatro-advisor-data", "balatro-advisor-fixtures"])
        hidden = [Path(p) for p in got["hide"]]
        want = [Path(p) for p in got["kept"]] + [home / mirror, home / "balatro-advisor-data", home / "balatro-advisor-fixtures"]
        for p in want:
            self.assertTrue(any(h == p or h in p.parents for h in hidden), f"an agent can read {p}")

    def test_every_checkout_of_this_repo_is_hidden(self):  # its docs name what happened on the benchmark's seeds
        home, got = self.probe([".t3/worktrees/balatro-advisor/one"])
        for p in (REPO, home / ".t3/worktrees/balatro-advisor"):
            self.assertIn(str(p), got["hide"])

    def test_every_hidden_folder_of_a_fresh_checkout_exists(self):  # a batch's worktree has no fixtures, and bwrap stops on a missing one
        _, got = self.probe()
        self.assertEqual([p for p in got["hide"] if p.startswith(f"{REPO}/") and not Path(p).is_dir()], [])

    def test_a_copy_this_machine_lacks_isnt_named(self):  # vibe_run's bwrap stops on one
        home, got = self.probe()
        self.assertEqual([p for p in got["hide"] if p.startswith(str(home))], [str(home / ".local/share/balatro-advisor")])

    def test_every_claude_accounts_records_are_hidden(self):
        home, got = self.probe([f"{d}/{n}" for d in (".claude", ".claude-main") for n in ("projects", "tasks", "skills")])
        for d in (".claude", ".claude-main"):
            for n in ("projects", "tasks", "skills"):
                self.assertIn(str(home / d / n), got["box"])


if __name__ == "__main__":
    unittest.main()
