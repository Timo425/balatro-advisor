"""README's benchmark scoreboard (tools/bench_image.py): who gets a row, by which batch, under what name."""
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import bench_image  # noqa: E402


def row(agent="", wins=1, antes=5, **more):
    return {"label": f"{agent or 'bot'}-{wins}", "agent": agent, "wins": wins, "antes": [9] * wins + [antes] * (25 - wins), "seeds": 25, "of": 25, "bench": bench_image.BENCH,
            "mean_ante": antes, "budget": "", "never_skip": False, "date": "2026-12-24", "commit": "abc1234", **more}


class Scoreboard(unittest.TestCase):
    def test_a_row_a_player_by_its_latest_full_batch_the_advice_alone_first(self):
        rows = [row(wins=4), row(wins=2), row("mistral-5-0-nano high", 1), row("claude-haiku-5-5 high", 3), row("claude-haiku-5-5 high", 9, seeds=24),
                row(wins=8, budget="small"), row(wins=7, never_skip=True), row(wins=6, bench="another benchmark")]
        self.assertEqual([r["label"] for r in bench_image.players(rows)], ["bot-2", "claude-haiku-5-5 high-3", "mistral-5-0-nano high-1"])

    def test_names(self):
        for agent, who in (("", "Advice only"), ("mistral-5-0-nano high", "Mistral 5 Nano, high thinking"),
                           ("claude-haiku-5-5-20261001 low", "Claude Haiku 5.5, low thinking"),
                           ("gpt-5-5-codex high game view", "GPT 5.5 Codex, high thinking, game view")):
            self.assertEqual(bench_image.full_name(row(agent)), who)

    @unittest.skipUnless(bench_image.Image, "needs Pillow")
    def test_any_number_of_players_draws(self):
        for n in (0, 1, 2, 9):
            img = bench_image.draw([row()] + [row(f"mistral-{i}-nano high", 12) for i in range(n)])
            self.assertEqual(img.width, 1680)

    def test_the_reminder_only_where_the_runs_are(self):
        with mock.patch.object(bench_image.status, "bot_runs", return_value=([], 0)):
            for rows, says in (([], False), ([row()], False), ([{**row(), "label": x} for x in bench_image.shown()], True)):
                with mock.patch.object(bench_image.status, "bench_rows", return_value=rows):
                    self.assertEqual(bench_image.missing(), says)

    def test_readme_has_the_places_to_write_in(self):
        body = bench_image.README.read_text(encoding="utf-8")
        for part in ("picture", "table"):
            self.assertEqual(len(bench_image.marked(part).findall(body)), 1, part)
        self.assertTrue(bench_image.shown())


if __name__ == "__main__":
    unittest.main()
