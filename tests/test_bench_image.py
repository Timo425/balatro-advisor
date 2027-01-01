"""README's benchmark scoreboard (tools/bench_image.py): who gets a row, by which batch, under what name."""
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import bench_image  # noqa: E402


OLD, NEW = "Anaglyph Deck", "15 decks"


def row(agent="", wins=1, antes=5, bench=OLD, **more):
    of = len(bench_image.status.bench_data.BENCHES[bench]) if bench in bench_image.status.bench_data.BENCHES else 25
    return {"label": f"{agent or 'bot'}-{wins}", "agent": agent, "wins": wins, "antes": [9] * wins + [antes] * (of - wins), "seeds": of, "of": of, "bench": bench,
            "mean_ante": antes, "budget": "", "never_skip": False, "date": "2026-12-24", "commit": "abc1234", **more}


class Scoreboard(unittest.TestCase):
    def test_a_row_a_player_by_its_latest_full_batch_the_advice_alone_first(self):
        rows = [row(wins=4), row(wins=2), row("mistral-5-0-nano high", 1), row("claude-haiku-5-5 high", 3), row("claude-haiku-5-5 high", 9, seeds=24),
                row(wins=8, budget="small"), row(wins=7, never_skip=True), row(wins=6, bench="another benchmark")]
        self.assertEqual([r["label"] for r in bench_image.players(rows, OLD)], ["bot-2", "claude-haiku-5-5 high-3", "mistral-5-0-nano high-1"])

    def test_the_newest_benchmark_first_an_older_one_only_with_its_models(self):
        bots, model = [row(wins=4), row(wins=2)], row("mistral-5-0-nano high", 1)
        new = row(wins=5, bench=NEW)
        for rows, sets in ((bots, [["bot-2"]]), (bots + [model], [["bot-2", model["label"]]]), (bots + [new], [["bot-5"]]),
                           (bots + [model, new], [["bot-5"], ["bot-2", model["label"]]]),
                           (bots + [model, {**new, "seeds": 44}], [["bot-2", model["label"]]])):  # 44 of its 45 seeds: not a batch yet
            self.assertEqual([[r["label"] for r in s] for s in bench_image.shows(rows)[0]], sets)
        self.assertEqual([r["label"] for r in bench_image.shows(bots + [model, new, row(wins=9, budget="small")])[1]], ["bot-4", "bot-2", "bot-5"])

    def test_the_mean_antes_range(self):
        low, high = bench_image.likely({"antes": [3, 5, 5, 7], "seeds": 4, "mean_ante": 5})
        self.assertAlmostEqual(high - 5, 1.6, 2)  # 1.96 x 1.633 / 2
        self.assertAlmostEqual(5 - low, high - 5)

    def test_names(self):
        for agent, who in (("", "Advice only"), ("mistral-5-0-nano high", "Mistral 5 Nano, high thinking"),
                           ("claude-haiku-5-5-20261001 low", "Claude Haiku 5.5, low thinking"),
                           ("gpt-5-5-codex high game view", "GPT 5.5 Codex, high thinking, game view")):
            self.assertEqual(bench_image.full_name(row(agent)), who)

    @unittest.skipUnless(bench_image.Image, "needs Pillow")
    def test_any_number_of_players_and_batches_draws(self):
        for n in (0, 1, 2, 9):
            for more in ([], [row(wins=0, antes=3, date="2026-10-29", label="bench-gold-412d099")], [row(wins=12, bench=NEW, date="2027-01-01")]):
                rows = sorted([row()] + more, key=lambda r: r["date"]) + [row(f"mistral-{i}-nano high", 12) for i in range(n)]
                self.assertEqual(bench_image.draw(*bench_image.shows(rows)).width, 1680)

    def test_the_reminder_only_where_the_runs_are(self):
        with mock.patch.object(bench_image.status, "bot_runs", return_value=([], 0)):
            for rows, says in (([], False), ([row()], False), ([{**row(), "label": x.replace("_", " ")} for x in bench_image.shown()], True)):
                with mock.patch.object(bench_image.status, "bench_rows", return_value=rows):
                    self.assertEqual(bench_image.missing(), says)

    def test_readme_has_the_places_to_write_in(self):
        body = bench_image.README.read_text(encoding="utf-8")
        for part in ("picture", "table"):
            self.assertEqual(len(bench_image.marked(part).findall(body)), 1, part)
        self.assertTrue(bench_image.shown())


if __name__ == "__main__":
    unittest.main()
